pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            one(TargetRule::PLAYER),
            &[Instruction::mill(PlayerSet::Targeted, 3)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colorless(1),
                quality: &ManaQuality::restricted(ManaRestriction::CastFromOwnGraveyard),
            })],
        ),
    ],
    ..CardRules::EMPTY
};
