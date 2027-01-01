const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::OtherColoredCreaturesYouControl(ChoiceColor::Red),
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
    extras: &CardExtras {
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::RED),
        one(TargetRule::Filtered {
            base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
            predicate: &TargetPredicate::Colors(colors::RED),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HASTE,
        }],
    )],
    ..CardRules::EMPTY
};
