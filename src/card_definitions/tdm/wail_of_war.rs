// Directly authored from the complete pinned Oracle and both XMage modes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Creatures target opponent controls get -1/-1 until end of turn.",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::grow_group(
                BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                -1,
                -1,
            )],
        },
        SpellMode {
            text: "Return up to two target creature cards from your graveyard to your hand.",
            targets: TargetPlan::up_to(2, TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
