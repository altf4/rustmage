const ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Hand,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Gain trample and haste",
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
            }],
        ),
        SpellMode {
            text: "Fight an opposing creature",
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::FightSource],
        },
    ])])],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            discard: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Red, ChoiceColor::Green],
            ))
        },
        targets: TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_ENCHANTMENT),
        program: &[
            Instruction::DESTROY,
            Instruction::ShuffleDiscardedSourceIntoLibrary,
            Instruction::draw(1),
        ],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
