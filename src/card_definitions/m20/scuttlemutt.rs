const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP
        },
        ActivatedAbility {
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::ChooseTargetColorsUntilEndTurn],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
