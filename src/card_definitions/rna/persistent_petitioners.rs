const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

const PLAYER: TargetPlan = one(TargetRule::PLAYER);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    deck_limit: None,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            targets: PLAYER,
            program: &[Instruction::mill(PlayerSet::Targeted, 1)],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(4),
                    filter: SacrificeFilter {
                        subtype: Some("Advisor"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: PLAYER,
            program: &[Instruction::mill(PlayerSet::Targeted, 12)],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
