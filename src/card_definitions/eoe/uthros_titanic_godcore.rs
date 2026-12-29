const ARTIFACTS: StatValue = StatValue::Count(CountFilter::controlled(ARTIFACT_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::STATION,
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Charge,
                minimum: 12,
            },
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::BLUE),
                &[Instruction::AddMana(ManaProduction::ChoiceStat {
                    colors: colors::BLUE,
                    amount: &ARTIFACTS,
                })],
            )
        },
    ],
    ..CardRules::EMPTY
};
