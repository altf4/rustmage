const GRAVE_CREATURE: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target creature card from your graveyard to your hand.",
            targets: one(GRAVE_CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return two target creature cards that share a creature type from your graveyard to your hand.",
            targets: TargetPlan::exactly(
                2,
                TargetRule::Grouped {
                    base: &GRAVE_CREATURE,
                    constraint: TargetGroupConstraint::SharedCreatureType,
                },
            ),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
