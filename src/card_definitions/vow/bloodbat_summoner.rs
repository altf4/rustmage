pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Token,
                },
                predicate: &TargetPredicate::Subtype("Blood"),
            },
        ),
        program: &[Instruction::ChangeForm {
            subject: Subject::Targets,
            mode: AnimationTypeMode::AddCreature,
            spec: &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Bat"]),
                base: Some((2, 2)),
                keywords: Keywords::FLYING.union(Keywords::HASTE),
                duration: AnimationDuration::Permanent,
            },
            colors: Some(colors::BLACK),
            base_size: None,
        }],
    }],
    ..CardRules::EMPTY
};
