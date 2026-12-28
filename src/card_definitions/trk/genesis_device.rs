const BASIC_OR_PLANET: SearchSpec = SearchSpec::to_battlefield(
    SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Planet")]),
    1,
    true,
);
const ANY_LAND: SearchSpec = SearchSpec::to_battlefield(SearchFilter::Land, 1, true);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::search(BASIC_OR_PLANET)],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 0, 2, 0],
            tap: true,
            sacrifice: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrificeAnyNumber(SacrificeFilter::LAND),
            Instruction::SearchScaled {
                spec: ANY_LAND,
                maximum: AmountValue::MovedCount,
            },
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
