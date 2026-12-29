const SEARCH: Instruction = Instruction::search(SearchSpec::reveal_to_hand(
    SearchFilter::Kinds(ARTIFACT_KIND),
    1,
));
const RETURN: TargetPlan = one(TargetRule::in_your_graveyard(ARTIFACT_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Search your library for an artifact card.",
            targets: TargetPlan::NONE,
            program: &[SEARCH],
        },
        SpellMode {
            text: "Return target artifact card from your graveyard to your hand.",
            targets: RETURN,
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Choose both",
            targets: RETURN,
            program: &[SEARCH, Instruction::RETURN_TO_HAND],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
