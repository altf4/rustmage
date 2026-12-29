const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);
const fn hybrid(white: u32, black: u32) -> ManaCost {
    ManaCost {
        colored: [white, 0, black, 0, 0, 0],
        generic: 0,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::WHITE | colors::BLACK,
                amount: 1,
            })],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                alternatives: &[hybrid(3, 1), hybrid(2, 2), hybrid(1, 3), hybrid(0, 4)],
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 4]))
            },
            program: &[Instruction::draw(2)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
