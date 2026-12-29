const COMBAT: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: true,
    unless: Some(StepGuard::at_least(StatValue::ControllerHandSize, 7)),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::INDESTRUCTIBLE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(COMBAT)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        &[
            Instruction::draw(1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUpToPermanentsToHand { maximum: 1 },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::LAND,
                amount: AmountValue::Fixed(0),
                optional_skip: None,
            },
        ],
    )],
    ..CardRules::EMPTY
};
