pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
            StaticAbilityFragment::AttachmentTrigger(0),
            StaticAbilityFragment::attachment_stats(2, 0),
        ],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::YOUR_UPKEEP),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(
                DepartureRule::EQUIPPED_CREATURE_DIES,
            ),
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::GainControl {
                subject: Subject::Source,
                controller: PlayerSet::Targeted,
            }],
        },
    ],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
