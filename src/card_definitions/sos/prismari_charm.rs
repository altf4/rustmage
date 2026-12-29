// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Surveil 2, then draw a card.",
            targets: TargetPlan::NONE,
            program: &[Instruction::surveil(2), Instruction::draw(1)],
        },
        SpellMode {
            text: "Deal 1 damage to each of one or two targets.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Any,
                min: 1,
                max: 2,
            }),
            program: &[Instruction::damage(1)],
        },
        SpellMode {
            text: "Return target nonland permanent to its owner's hand.",
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
