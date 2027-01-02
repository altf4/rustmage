pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileFromHandLinked,
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            kinds: INSTANT_KIND,
            tokens: Some(false),
            ..SacrificeFilter::ANY
        },
        amount: AmountValue::Fixed(1),
        optional_skip: Some(0),
    }])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::ZERO),
        &[
            Instruction::ActivationXFromLinkedExileManaValue,
            Instruction::CopyLinkedExileCardsCastFree,
        ],
    )],
    ..CardRules::EMPTY
};
