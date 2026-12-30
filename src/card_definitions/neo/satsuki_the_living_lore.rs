pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::tap(&[Instruction::put_group_counters(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Saga"),
                ..BattlefieldFilter::YOURS
            }]),
            CounterKind::Lore,
            1,
        )])
    }],
    triggers: &[TriggeredAbility::dies(&[Instruction::optional_modes(&[
        SpellMode::no_modes("Choose no modes."),
        SpellMode {
            text: "Return target Saga or enchantment creature you control.",
            targets: one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &TargetRule::your_permanent(ENCHANTMENT_KIND),
                    predicate: &TargetPredicate::Subtype("Saga"),
                },
                TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Kinds(ENCHANTMENT_KIND),
                },
            ])),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return target Saga card from your graveyard.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Saga"),
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ])])],
    ..CardRules::EMPTY
};
