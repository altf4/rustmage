// Direct typed behavior from the pinned Oracle and XMage sources.
const SACRIFICE_FOOD: AdditionalCost = AdditionalCost::sacrifice(SacrificeFilter::FOOD);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5246),
        1,
    )])],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    additional: Some(SACRIFICE_FOOD),
                    ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
                },
                one(TargetRule::CREATURE),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            )
        },
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(SACRIFICE_FOOD),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
