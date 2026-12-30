pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCast,
        &[Instruction::ShuffleHandAndGraveyardThenDraw {
            players: PlayerSet::Controller,
            amount: 7,
        }],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::FreeFirstSpellOnOwnTurn],
    }],
    ..CardRules::EMPTY
};
