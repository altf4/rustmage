pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter {
                    keyword: Keywords::FLYING,
                    ..CreatureFilter::ANY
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
