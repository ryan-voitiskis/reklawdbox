pub(crate) fn required_nullable_offset_schema(
    generator: &mut schemars::SchemaGenerator,
) -> schemars::Schema {
    <Option<usize> as schemars::JsonSchema>::json_schema(generator)
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, schemars::JsonSchema)]
pub(crate) struct OffsetPage {
    pub(crate) total: usize,
    pub(crate) returned: usize,
    pub(crate) offset: usize,
    #[schemars(required, schema_with = "required_nullable_offset_schema")]
    pub(crate) next_offset: Option<usize>,
    pub(crate) has_more: bool,
}

pub(crate) fn offset_page_bounds(
    total: usize,
    offset: usize,
    page_size: usize,
) -> (std::ops::Range<usize>, OffsetPage) {
    let start = offset.min(total);
    let returned = if page_size == 0 {
        0
    } else {
        page_size.min(total - start)
    };
    let end = start + returned;
    let has_more = page_size > 0 && offset.saturating_add(returned) < total;
    let next_offset = has_more.then_some(offset.saturating_add(returned));
    (
        start..end,
        OffsetPage {
            total,
            returned,
            offset,
            next_offset,
            has_more,
        },
    )
}
