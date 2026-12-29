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
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
            },
            program: &[Instruction::DestroyRandomCreatureThatAttackedThisTurn],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
