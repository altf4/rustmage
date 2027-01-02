pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RemoveAbilities {
                subject: Subject::Targets,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&["Weird"]),
                    base: Some((0, 1)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: Some(colors::RED),
                base_size: None,
            },
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20071)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
