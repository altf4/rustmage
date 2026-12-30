pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalLandPlays(1)],
    }],
    triggers: &[TriggeredAbility::enters(&[Instruction::exile_for_play(
        AmountValue::ChosenX,
        ExileWindow::ThroughNextTurn,
    )])],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
