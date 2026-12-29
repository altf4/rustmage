const BONUS: Stats = Stats {
    power: 2,
    toughness: 1,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::AttachedToSource,
                ..DepartureRule::CREATURE_DIES
            }),
            &[
                Instruction::may(2),
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddCreatureWithoutEquipment,
                    spec: &AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Named(&["Construct"]),
                        base: Some((2, 1)),
                        keywords: Keywords::FLYING,
                        duration: AnimationDuration::Permanent,
                    },
                    colors: None,
                    base_size: None,
                },
                Instruction::GrantSourcePermanentTrigger(1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::counter_unless_pay::<1>(
                CounterSubject::Related,
            )],
        ),
    ],
    static_groups: GROUPS,
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
