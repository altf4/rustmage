// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green; 2])),
        one(TargetRule::your_permanent(LAND_KIND)),
        &[
            Instruction::ActivationX,
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            },
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((0, 0)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::Permanent,
                },
            ),
        ],
    )],
    ..CardRules::EMPTY
};
