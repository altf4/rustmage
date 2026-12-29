const TAP: ActivatedAbility = ActivatedAbility::TAP_GREEN;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: 16,
                amount: &StatValue::Count(CountFilter::controlled(1)),
            })],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
