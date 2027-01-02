const RED: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ColoredCreaturesYouControl(ChoiceColor::Red),
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const WHITE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ColoredCreaturesYouControl(ChoiceColor::White),
    bonus_power: 0,
    bonus_toughness: 1,
    ..RED
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::LiveBonus(0, RED)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::LiveBonus(1, WHITE)],
        },
    ],
    extras: &CardExtras {
        live_static_effects: &[RED, WHITE],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Red, ChoiceColor::White],
            ))
        },
        &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::ExileAndRemember,
            ),
            Instruction::ScheduleStepWithExiledResult {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[
            Instruction::ReturnDelayedExiledPermanentsToOwnersRemember,
            Instruction::GrantRememberedCreatures(Keywords::HASTE),
        ],
    )],
    ..CardRules::EMPTY
};
