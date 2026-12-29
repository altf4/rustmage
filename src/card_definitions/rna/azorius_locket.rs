const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

const fn hybrid(white: u32, blue: u32) -> ManaCost {
    ManaCost {
        colored: [white, blue, 0, 0, 0, 0],
        generic: 0,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::WHITE | colors::BLUE,
                amount: 1,
            })],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                alternatives: &[hybrid(3, 1), hybrid(2, 2), hybrid(1, 3), hybrid(0, 4)],
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost {
                    generic: 0,
                    colored: hybrid(4, 0).colored,
                })
            },
            program: &[Instruction::draw(2)],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
