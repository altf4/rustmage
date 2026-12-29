const GRAVEYARD: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
    1,
    1,
);
const BLACK: Mana = [0, 0, 1, 0, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(GRAVEYARD)],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost {
                    colored: GREEN,
                    generic: 0,
                }],
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                tap: true,
                ..ActivationCost::mana(ManaCost {
                    generic: 0,
                    colored: BLACK,
                })
            },
            &[
                Instruction::ActivationX,
                Instruction::SearchCreaturesUpToChosenX(SearchSpec::to_battlefield(
                    SearchFilter::Creature,
                    1,
                    false,
                )),
            ],
        )
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
