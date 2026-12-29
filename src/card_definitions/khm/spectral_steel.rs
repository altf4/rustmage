const OTHER_GRAVE: TargetRule = TargetRule::other_in_your_graveyard(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 2)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
            },
            one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &OTHER_GRAVE,
                    predicate: &TargetPredicate::Subtype("Aura"),
                },
                TargetRule::Filtered {
                    base: &OTHER_GRAVE,
                    predicate: &TargetPredicate::Subtype("Equipment"),
                },
            ])),
            &[Instruction::RETURN_TO_HAND],
        )
    }],
    ..CardRules::EMPTY
};
