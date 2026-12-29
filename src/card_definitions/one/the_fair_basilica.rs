const WHITE: [u32; 6] = [1, 0, 0, 0, 0, 0];
const TAP: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Fixed(WHITE))]);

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
                    colored: WHITE,
                })
            },
            program: &[Instruction::draw(1)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
