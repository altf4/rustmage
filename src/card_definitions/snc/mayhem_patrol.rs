// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 1, 0)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfDies),
            &[Instruction::draw(1)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceBlitzed),
            ),
            StaticAbilityFragment::SourceConditionalDeathTrigger {
                condition: StatValue::SourceBlitzed,
                ability: 1,
            },
        ],
    }],
    extras: &CardExtras {
        blitz: Some(&BlitzSpec::fixed(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Red],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
