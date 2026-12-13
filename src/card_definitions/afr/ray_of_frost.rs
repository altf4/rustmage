const NO_BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};

const HAS_RED: StatValue = StatValue::AttachedPermanentHasColor(ChoiceColor::Red);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: NO_BONUS,
    }),
    keywords: Keywords::FLASH,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::RemoveLiveAbilities(
                LiveStaticEffect {
                    recipients: LiveStatRecipients::AttachedOfColor(ChoiceColor::Red),
                    condition: None,
                    power: None,
                    toughness: None,
                    bonus_power: 0,
                    bonus_toughness: 0,
                    keywords: Keywords::NONE,
                    cannot_block_subtype: None,
                },
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedUntap(
                UntapRestriction::ControllerStep,
            )],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: HAS_RED,
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::TapAttached],
    }],
    ..CardRules::EMPTY
};
