pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::OtherControlledCreaturesWithCounter(CounterKind::PlusOne),
                1,
            ),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            4,
            &[ChoiceColor::Blue, ChoiceColor::Green],
        )),
        &[Instruction::Adapt(4)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CounterKeywords(
            CounterGrant::plus_one(Keywords::TRAMPLE),
        )],
    }],
    ..CardRules::EMPTY
};
