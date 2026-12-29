pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::FilteredCost {
            action: CostAction::ReturnToHand,
            any: &[
                CostMatch::Color(ChoiceColor::Blue),
                CostMatch::Color(ChoiceColor::Black),
            ],
        },
        players: PlayerSet::Controller,
        filter: SacrificeFilter::CREATURE,
        amount: AmountValue::Fixed(1),
        optional_skip: None,
    }])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 1,
            ..ActivationCost::ZERO
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    ..CardRules::EMPTY
};
