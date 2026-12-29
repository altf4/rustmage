pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayPayMana {
            cost: ManaCost::with_symbols(4, &[ChoiceColor::White]),
            skip: 1,
        },
        Instruction::JobSelect {
            token: Card::from_catalogue_id(9294),
        },
    ])],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 1)],
    }],
    ..CardRules::EMPTY
};
