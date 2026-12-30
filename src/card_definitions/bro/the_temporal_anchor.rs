pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileOnOwnTurn],
    }],
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::YOUR_UPKEEP, &[Instruction::scry(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::ScryToBottom,
            &[Instruction::ExileLibraryBottomForScryLinked],
        ),
    ],
    ..CardRules::EMPTY
};
