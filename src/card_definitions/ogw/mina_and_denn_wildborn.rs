pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalLandPlays(1)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnLands(1),
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Red, ChoiceColor::Green],
            ))
        },
        one(TargetRule::CREATURE),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::TRAMPLE,
        }],
    )],
    ..CardRules::EMPTY
};
