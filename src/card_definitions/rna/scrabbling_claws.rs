const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyard,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
            },
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::EXILE, Instruction::draw(1)],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
