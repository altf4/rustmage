// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter::CREATURE],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Nonlegendary,
            }),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::CopyTargetToOtherControlledCreatures,
            ],
        )
    }],
    ..CardRules::EMPTY
};
