pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::PLAYER),
            &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyard,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana(generic(1)).with_self_sacrifice(),
            one(TargetRule::graveyard(0, TargetRelation::Any)),
            &[Instruction::EXILE, Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
