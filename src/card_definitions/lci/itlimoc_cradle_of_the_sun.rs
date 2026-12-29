const TAP: ActivatedAbility = ActivatedAbility::TAP_GREEN;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: colors::GREEN,
                amount: &StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
            })],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
