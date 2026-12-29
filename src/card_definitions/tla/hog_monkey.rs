// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::HasCounter(CounterKind::PlusOne),
        }),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::MENACE,
        }],
    }],
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(5)),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                2,
            )],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
