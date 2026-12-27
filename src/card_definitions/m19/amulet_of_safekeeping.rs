const DEBUFF: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::CreatureTokens,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: -1,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        live_static_effects: &[DEBUFF],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, DEBUFF)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentTargetsController,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: generic(1),
            subject: CounterSubject::RelatedAbilityController,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};
