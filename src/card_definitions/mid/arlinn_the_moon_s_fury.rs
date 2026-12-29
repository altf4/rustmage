pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(2),
                &[Instruction::AddMana(ManaProduction::Fixed([
                    0, 0, 0, 1, 1, 0,
                ]))],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(0),
                &[Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::ReplaceWithCreature,
                    spec: &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Named(&["Werewolf"]),
                        base: Some((5, 5)),
                        keywords: Keywords::TRAMPLE
                            .union(Keywords::INDESTRUCTIBLE.union(Keywords::HASTE)),
                        duration: AnimationDuration::EndOfTurn,
                    },
                    colors: None,
                    base_size: None,
                }],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
