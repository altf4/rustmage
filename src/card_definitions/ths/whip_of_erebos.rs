pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::controlled(CREATURE_KIND, false, Keywords::LIFELINK),
        )],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Black; 2])),
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::UnearthTarget],
        )
    }],
    ..CardRules::EMPTY
};
