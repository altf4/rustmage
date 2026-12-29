pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::IfSubjectSubtype {
                subject: Subject::Targets,
                subtype: "Spirit",
                skip: 2,
            },
            Instruction::DamageWithController {
                damage: 5,
                controller_damage: AmountValue::Fixed(2),
            },
            Instruction::Skip(1),
            Instruction::damage(5),
        ],
    ),
    ..CardRules::EMPTY
};
