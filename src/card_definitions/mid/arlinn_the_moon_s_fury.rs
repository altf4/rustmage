pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 1, 1, 0,
            ]))],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::ReplaceWithCreature,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&["Werewolf"]),
                    base: Some((5, 5)),
                    keywords: Keywords::TRAMPLE
                        .union(Keywords::INDESTRUCTIBLE.union(Keywords::HASTE)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: None,
                base_size: None,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
