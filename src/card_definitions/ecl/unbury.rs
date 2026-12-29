// Direct typed behavior from the pinned Oracle and complete XMage sources.
const GRAVE: TargetRule = TargetRule::in_your_graveyard(1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target creature card from your graveyard to your hand.",
            targets: one(GRAVE),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return two target creature cards that share a creature type from your graveyard to your hand.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &GRAVE,
                    constraint: TargetGroupConstraint::SharedCreatureType,
                },
                min: 2,
                max: 2,
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
