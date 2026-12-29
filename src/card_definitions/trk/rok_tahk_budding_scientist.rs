// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::Controlled(CREATURE_KIND),
            ManaProduction::colored(ChoiceColor::Green, 2),
        )],
    }],
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(6016),
        1,
    )])],
    ..CardRules::EMPTY
};
