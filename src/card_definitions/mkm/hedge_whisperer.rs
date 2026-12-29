pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::CollectEvidence(4),
                    filter: SacrificeFilter::ANY,
                }),
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green]))
            },
            one(TargetRule::your_permanent(LAND_KIND)),
            &[Instruction::AnimateTargetsWhileSourceTapped {
                creature_types: &["Plant", "Boar"],
                colors: colors::GREEN,
                base: (5, 5),
                keywords: Keywords::HASTE,
            }],
        )
    }],
    ..CardRules::EMPTY
};
