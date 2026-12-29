pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(3))],
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayPayMana {
            cost: generic(2),
            skip: 1,
        },
        Instruction::JobSelect {
            token: Card::from_catalogue_id(9300),
        },
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(3, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
        ],
    }],
    ..CardRules::EMPTY
};
