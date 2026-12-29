const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::mill(PlayerSet::Controller, 1)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                exile_self: true,
                ..ActivationCost::mana(generic(2))
            },
            targets: TargetPlan::up_to(5, TargetRule::in_your_graveyard(0)),
            program: &[Instruction::ShuffleGraveyardTargets {
                library: ShuffleLibrary::Controller,
                cards_group: 0,
            }],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
