pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter {
                    relation: -1,
                    other: false,
                    subtype: None,
                    keyword: Keywords::FLYING,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                skip: 2,
            },
            Instruction::PowerDamage {
                sources: &[0],
                recipients: CreaturePowerDamageRecipients::TargetGroup(0),
                factor: 2,
            },
            Instruction::Skip(1),
            Instruction::power_damage(&[0], 0),
        ],
    ),
    ..CardRules::EMPTY
};
