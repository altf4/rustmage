const COMBAT_KEYWORDS: Keywords = Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card::from_catalogue_id(6678),
    }])],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Red],
    ))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::ControllerTurn,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: COMBAT_KEYWORDS,
            },
        }],
    }],
    ..CardRules::EMPTY
};
