pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[Instruction::draw(1)],
    )],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MustBeBlocked],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::KeywordGrant(
                    KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceBlitzed),
                ),
                StaticAbilityFragment::SourceConditionalDeathTrigger {
                    condition: StatValue::SourceBlitzed,
                    ability: 0,
                },
            ],
        },
    ],
    extras: &CardExtras {
        blitz: Some(&BlitzSpec::fixed(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Green],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
