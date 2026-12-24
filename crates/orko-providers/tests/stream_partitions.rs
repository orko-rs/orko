use futures::{executor::block_on, stream, TryStreamExt};
use orko_core::CompletionChunk;
use orko_providers::codec::parse_stream;
use proptest::prelude::*;
use serde_json::json;
use std::convert::Infallible;

fn read<'a>(parts: impl Iterator<Item = &'a [u8]> + Send) -> Vec<CompletionChunk> {
    let bytes = stream::iter(parts.map(Ok::<_, Infallible>));
    block_on(parse_stream(bytes).try_collect()).unwrap()
}

fn partitioned_stream() -> impl Strategy<Value = (Vec<u8>, Vec<usize>)> {
    (".{0,24}", prop_oneof![Just("\n"), Just("\r\n")]).prop_flat_map(|(text, eol)| {
        let delta = json!({"choices": [{"delta": {"content": format!("✓ {text}")}}]});
        let call = json!({
            "index": 0, "id": "call_a", "type": "function",
            "function": {"name": "lookup", "arguments": json!({"key": text}).to_string()}
        });
        let tool = json!({
            "choices": [{"delta": {"tool_calls": [call]}, "finish_reason": "tool_calls"}]
        });
        let usage = json!({"choices": [], "usage": {"prompt_tokens": 12, "completion_tokens": 5}});
        let wire = [
            ": keep-alive".to_owned(),
            format!("data: {delta}"),
            format!("data: {tool}"),
            format!("data: {usage}"),
            "data: [DONE]".to_owned(),
            String::new(),
        ]
        .join(&eol.repeat(2))
        .into_bytes();
        let cuts = prop::collection::vec(0..=wire.len(), 1..64);
        (Just(wire), cuts)
    })
}

proptest! {
    #[test]
    fn byte_partitions_preserve_completion_chunks((wire, mut cuts) in partitioned_stream()) {
        let expected = read(std::iter::once(wire.as_slice()));
        prop_assert_eq!(expected.len(), 3);

        // Equal offsets deliberately produce empty reads. Cuts may split a UTF-8 character.
        cuts.extend([0, wire.len()]);
        cuts.sort_unstable();
        let actual = read(cuts.windows(2).map(|pair| &wire[pair[0]..pair[1]]));
        prop_assert_eq!(actual.len(), expected.len());
        for (a, b) in actual.iter().zip(&expected) {
            prop_assert_eq!(&a.content, &b.content);
            prop_assert_eq!(&a.reasoning, &b.reasoning);
            prop_assert_eq!(&a.refusal, &b.refusal);
            prop_assert_eq!(a.finish_reason, b.finish_reason);
            prop_assert_eq!(a.usage, b.usage);
            prop_assert_eq!(a.tool_calls.len(), b.tool_calls.len());
            for (left, right) in a.tool_calls.iter().zip(&b.tool_calls) {
                prop_assert_eq!(left.index, right.index);
                prop_assert_eq!(&left.id, &right.id);
                prop_assert_eq!(&left.name, &right.name);
                prop_assert_eq!(&left.arguments, &right.arguments);
            }
        }
    }
}
