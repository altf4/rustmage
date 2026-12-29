// Permanent, exact-incarnation evolution with resolution-time subtype prerequisites.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::White])],
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
            },
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Kithkin", "Scout"]),
                    base: Some((2, 3)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
                colors: None,
                base_size: None,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Green]),
                    ManaCost::with_symbols(1, &[ChoiceColor::White; 2]),
                ],
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green; 2]))
            },
            &[Instruction::EvolveSource {
                required: "Scout",
                types: &["Kithkin", "Soldier"],
                stats: Some(Stats {
                    power: 4,
                    toughness: 5,
                }),
                keywords: Keywords::NONE,
                ability: None,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(
                        3,
                        &[ChoiceColor::White, ChoiceColor::Green, ChoiceColor::Green],
                    ),
                    ManaCost::with_symbols(
                        3,
                        &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Green],
                    ),
                    ManaCost::with_symbols(3, &[ChoiceColor::White; 3]),
                ],
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green; 3]))
            },
            &[Instruction::EvolveSource {
                required: "Soldier",
                types: &["Kithkin", "Avatar"],
                stats: Some(Stats {
                    power: 7,
                    toughness: 8,
                }),
                keywords: Keywords::PROTECTION_OPPONENTS,
                ability: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
