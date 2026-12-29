// Direct typed back face from the paired Oracle and XMage sources.
const PERMANENT_CARDS: StatValue =
    StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: colors::ALL,
            amount: &PERMANENT_CARDS,
        },
    )])],
    ..CardRules::EMPTY
};
