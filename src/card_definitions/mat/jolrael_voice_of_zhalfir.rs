pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: TargetPlan::up_to(1, TargetRule::your_permanent(LAND_KIND)),
            program: &[Instruction::AnimateTargetsScaled {
                creature_types: AnimationCreatureTypes::Additional(&["Bird"]),
                colors: colors::BLUE | colors::GREEN,
                size: AmountValue::Stat(StatValue::ControllerHandSize),
                keywords: Keywords::FLYING.union(Keywords::HASTE),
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
