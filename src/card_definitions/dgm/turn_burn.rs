pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Any),
        ]),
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
            Instruction::SelectGroup(1),
            Instruction::damage(2),
        ],
    ),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(20072),
            Card::from_catalogue_id(20073),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
