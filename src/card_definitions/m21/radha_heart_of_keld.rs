const FIRST_STRIKE: KeywordGrant = KeywordGrant::source(Keywords::FIRST_STRIKE).during_your_turn();

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(FIRST_STRIKE)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::LookAtLibraryTop,
                StaticAbilityFragment::PlayLandFromLibraryTop,
            ],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            4,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};
