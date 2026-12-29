pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card(6678),
    }])],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(4, 4)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE)],
        },
    ],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        5,
        &[ChoiceColor::Green; 2],
    ))],
    ..CardRules::EMPTY
};
