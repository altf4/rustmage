// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[Instruction::draw(1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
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
    }],
    extras: &CardExtras {
        blitz: Some(&BlitzSpec {
            life: 2,
            from_graveyard: true,
            ..BlitzSpec::fixed(ManaCost::with_symbols(2, &[ChoiceColor::Black; 2]))
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
