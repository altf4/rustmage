pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::LookLibraryTopPlayFreeElseHand(
                AmountValue::DamageEventAmount,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfDies),
            &[Instruction::draw(1)],
        ),
    ],
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceBlitzed),
            ),
            StaticAbilityFragment::SourceConditionalDeathTrigger {
                condition: StatValue::SourceBlitzed,
                ability: 1,
            },
        ],
    }],
    extras: &CardExtras {
        blitz: Some(&BlitzSpec::fixed(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Black, ChoiceColor::Red, ChoiceColor::Green],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
