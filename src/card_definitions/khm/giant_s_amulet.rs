pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Blue],
            ))],
            1,
        ),
        Instruction::JobSelect {
            token: Card::from_catalogue_id(9296),
        },
    ])],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(0, 1),
            StaticAbilityFragment::EquippedCreatureGrantsSelfKeywordsWhileUntapped(
                Keywords::HEXPROOF,
            ),
        ],
    }],
    ..CardRules::EMPTY
};
