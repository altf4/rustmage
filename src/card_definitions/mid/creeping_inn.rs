pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileGraveyardLinked,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(1),
        },
        Instruction::DrainLife {
            amount: AmountValue::LinkedExileCardsOfKinds(CREATURE_KIND),
            gain: DrainGain::SameAmount,
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(4)),
        &[Instruction::PhaseOut(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
