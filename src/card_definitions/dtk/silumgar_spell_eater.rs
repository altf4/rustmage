pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::SPELL),
        program: &[Instruction::counter_unless_pay::<3>(
            CounterSubject::Targets,
        )],
    }],
    ..CardRules::EMPTY
};
