pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyardCards(1),
                filter: SacrificeFilter {
                    kinds: INSTANT_OR_SORCERY,
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::modal(&[
            SpellMode {
                text: "Counter target noncreature spell unless its controller pays {2}.",
                targets: one(TargetRule::Spell {
                    controller: CastRelation::Any,
                    kinds: 0,
                    excluded: CREATURE_KIND,
                }),
                program: &[Instruction::counter_unless_pay::<2>(
                    CounterSubject::Targets,
                )],
            },
            SpellMode::untargeted(
                "This creature gets +1/+1 until end of turn.",
                &[Instruction::grow(Subject::Source, 1, 1)],
            ),
            SpellMode {
                text: "Tap target creature.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::Tap(Subject::Targets)],
            },
            SpellMode {
                text: "Untap target creature.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::Untap(Subject::Targets)],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
