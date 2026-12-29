const BASIC_OR_PLANET: SearchSpec = SearchSpec::to_battlefield(
    SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Planet")]),
    1,
    true,
);
const ANY_LAND: SearchSpec = SearchSpec::to_battlefield(SearchFilter::Land, 1, true);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        BASIC_OR_PLANET,
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]))
                .with_self_sacrifice(),
            &[
                Instruction::MaySacrificeAnyNumber(SacrificeFilter::LAND),
                Instruction::SearchScaled {
                    spec: ANY_LAND,
                    maximum: AmountValue::MovedCount,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
