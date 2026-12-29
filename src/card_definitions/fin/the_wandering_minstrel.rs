pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Town"),
                    ..CountFilter::controlled(0)
                }),
                5,
            ),
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        &[Instruction::create_tokens(Card(5307), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &ChoiceColor::ALL)),
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Town"),
                    ..CountFilter::controlled(0)
                })),
                keywords: Keywords::NONE,
            },
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledEntryUntapped(2)],
    }],
    ..CardRules::EMPTY
};
