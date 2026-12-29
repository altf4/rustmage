// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::grow(Subject::Targets, 3, 1),
                Instruction::ChangeForm {
                    subject: Subject::Targets,
                    mode: AnimationTypeMode::PreserveCardTypes,
                    spec: &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Additional(&["Dinosaur"]),
                        base: None,
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    colors: None,
                    base_size: None,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
