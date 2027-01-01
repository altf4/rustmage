pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::lose_life(1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(3, 3),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card(19629),
            ManaCost::with_symbols(3, &[ChoiceColor::Black; 2]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
