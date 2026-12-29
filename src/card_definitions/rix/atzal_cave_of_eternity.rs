// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Black, ChoiceColor::Green],
                ))
            },
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
