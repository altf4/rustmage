// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::power_damage(&[0], 0),
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::ANY
                },
                skip: 1,
            },
            Instruction::DamageTargetController(2),
        ],
    ),
    ..CardRules::EMPTY
};
