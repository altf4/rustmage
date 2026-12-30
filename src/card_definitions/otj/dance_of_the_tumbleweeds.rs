const SEARCH: Instruction = Instruction::search(SearchSpec::to_battlefield(
    SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Desert")]),
    1,
    false,
));
const ELEMENTAL: Instruction = Instruction::CreateSizedToken {
    token: Card::from_catalogue_id(5614),
    size: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Search for a basic land or Desert", &[SEARCH]),
        SpellMode::untargeted("Create an Elemental", &[ELEMENTAL]),
        SpellMode::untargeted(
            "Search for a land, then create an Elemental",
            &[SEARCH, ELEMENTAL],
        ),
    ]),
    mode_costs: Some(&[generic(1), generic(3), generic(4)]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
