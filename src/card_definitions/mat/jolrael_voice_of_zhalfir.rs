pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: TargetPlan::up_to(1, TargetRule::your_permanent(LAND_KIND)),
            program: &[Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Bird"]),
                    base: None,
                    keywords: Keywords::FLYING.union(Keywords::HASTE),
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: Some(colors::BLUE | colors::GREEN),
                base_size: Some(AmountValue::Stat(StatValue::ControllerHandSize)),
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter::YOURS,
                    qualification: DamageQualification::AllKinds(LAND_KIND),
                },
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
