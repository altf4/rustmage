const BONUS: Stats = Stats {
    power: 3,
    toughness: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS),
            StaticAbilityFragment::AttachmentTrigger(0),
        ],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
            &[
                Instruction::may_sacrifice_for_grant(
                    SacrificeFilter {
                        kinds: ARTIFACT_KIND,
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                    1,
                ),
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage_amount(AmountValue::SourcePower)],
        },
    ],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
