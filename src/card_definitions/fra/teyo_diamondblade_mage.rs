// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::your_permanent(0)),
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DEATHTOUCH,
            },
            Instruction::PutCountersOnTargetKinds {
                kinds: CREATURE_KIND,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::PutCountersOnTargetKinds {
                kinds: PLANESWALKER_KIND,
                kind: CounterKind::Loyalty,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
