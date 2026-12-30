// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ARTIFACTS: StatValue = StatValue::Count(CountFilter::controlled(ARTIFACT_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: colors::BLUE,
            amount: &ARTIFACTS,
        })]),
    ],
    ..CardRules::EMPTY
};
