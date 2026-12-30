pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::STATION,
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Charge,
                minimum: 12,
            },
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(3, &[ChoiceColor::White])),
                one(TargetRule::your_permanent(ARTIFACT_KIND | ENCHANTMENT_KIND)),
                &[Instruction::copy_tokens_with(
                    Subject::Targets,
                    1,
                    CopyExceptions {
                        add_legendary: true,
                        ..CopyExceptions::NONE
                    },
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
