const CREATURES: StatValue = StatValue::Count(CountFilter::controlled(CREATURE_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::STATION,
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Charge,
                minimum: 12,
            },
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::GREEN),
                &[Instruction::AddMana(ManaProduction::ChoiceStat {
                    colors: colors::GREEN,
                    amount: &CREATURES,
                })],
            )
        },
    ],
    ..CardRules::EMPTY
};
