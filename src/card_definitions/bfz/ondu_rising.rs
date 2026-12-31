const ATTACKS: Instruction = Instruction::ScheduleTurnTrigger {
    event: TurnCallbackEvent::AnyCreatureAttacks,
    ability: 0,
    once: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[ATTACKS]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::White]),
            targets: TargetPlan::Single(AwakenSpec::LAND_TARGET),
            program: &[
                ATTACKS,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::GrantKeywords {
            subject: Subject::Entering,
            keywords: Keywords::LIFELINK,
        }],
    )],
    ..CardRules::EMPTY
};
