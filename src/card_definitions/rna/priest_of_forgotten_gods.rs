// Direct typed behavior from the pinned Oracle and XMage sources.
const CREATURE: SacrificeFilter = SacrificeFilter::CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(2),
                filter: SacrificeFilter {
                    other: true,
                    ..CREATURE
                },
            }),
            ..ActivationCost::TAP
        },
        TargetPlan::up_to(2, TargetRule::PLAYER),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::sacrifice(PlayerSet::Targeted, CREATURE, 1),
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Black, 2)),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
