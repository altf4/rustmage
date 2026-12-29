pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::Discard,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(1),
        },
        Instruction::draw(2),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(3))
        },
        &[Instruction::create_tapped_tokens(Card(5309), 1)],
    )],
    ..CardRules::EMPTY
};
