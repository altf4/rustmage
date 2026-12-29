pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card::from_catalogue_id(6678),
    }])],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Red; 2],
    ))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING.union(Keywords::HASTE)),
        ],
    }],
    ..CardRules::EMPTY
};
