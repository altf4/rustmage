const TAPPED: StatValue = StatValue::Not(&StatValue::SourceUntapped);

const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(1),
    toughness: Some(1),
    own_turn: false,
    condition: Some(TAPPED),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceTappedCreatureTypes(&["Human", "Citizen"]),
            StaticAbilityFragment::BaseStatSetter(BASE),
            StaticAbilityFragment::StaticRuleGrant(
                KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(TAPPED),
            ),
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        &[Instruction::Untap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
