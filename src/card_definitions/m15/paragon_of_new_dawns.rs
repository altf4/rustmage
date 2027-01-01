const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::OtherColoredCreaturesYouControl(ChoiceColor::White),
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 1,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, BONUS)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::WHITE),
        one(TargetRule::Filtered {
            base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
            predicate: &TargetPredicate::Colors(colors::WHITE),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::VIGILANCE,
        }],
    )],
    extras: &CardExtras {
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
