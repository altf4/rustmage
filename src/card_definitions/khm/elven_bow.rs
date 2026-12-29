pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayPayMana {
            cost: generic(2),
            skip: 1,
        },
        Instruction::JobSelect {
            token: Card::from_catalogue_id(5310),
        },
    ])],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 2),
            StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
        ],
    }],
    ..CardRules::EMPTY
};
