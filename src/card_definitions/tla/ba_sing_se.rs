// Direct typed behavior from Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessBasic,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
                },
                one(TargetRule::your_permanent(LAND_KIND)),
                &[
                    Instruction::AnimateEarthbendTargets,
                    Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
                    Instruction::RegisterEarthbendReturn,
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
