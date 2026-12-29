const GREEN: [u32; 6] = [0, 0, 0, 0, 1, 0];
const TAP: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Fixed(GREEN))]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost {
                    generic: 1,
                    colored: GREEN,
                })
            },
            program: &[Instruction::draw(1)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
