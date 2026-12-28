pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 65,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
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
