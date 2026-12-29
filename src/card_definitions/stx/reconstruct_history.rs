const fn optional_graveyard_card(kinds: u16) -> TargetSpec {
    TargetSpec {
        rule: TargetRule::in_your_graveyard(kinds),
        min: 0,
        max: 1,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            optional_graveyard_card(16),
            optional_graveyard_card(32),
            optional_graveyard_card(8),
            optional_graveyard_card(4),
            optional_graveyard_card(64),
        ]),
        &[
            Instruction::all_targets(TargetMove::Hand),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
