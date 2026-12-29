// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5246),
        1,
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::ControlledSubtype("Food"),
            ManaProduction::colored(ChoiceColor::Green, 1),
        )],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green; 2]))
            },
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Food"),
                        ..CountFilter::controlled(0)
                    })),
                    keywords: Keywords::NONE,
                },
            )],
        )
    }],
    ..CardRules::EMPTY
};
