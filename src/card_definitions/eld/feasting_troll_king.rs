pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCastFromOwnHand,
        &[Instruction::create_tokens(Card::from_catalogue_id(5246), 3)],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(3),
                    filter: SacrificeFilter::FOOD,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::ReturnSource(ReturnSpec::OWNER)],
        )
    }],
    ..CardRules::EMPTY
};
