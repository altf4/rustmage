const fn sacrifice_land(subtype: &'static str) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::Sacrifice,
        filter: SacrificeFilter {
            subtype: Some(subtype),
            ..SacrificeFilter::LAND
        },
    }
}

const ISLAND: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost {
        additional: Some(sacrifice_land("Island")),
        ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
    },
    &[Instruction::cannot_be_blocked(Subject::Source)],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLASH,
    activated: &[
        ISLAND,
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(sacrifice_land("Swamp")),
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            program: &[Instruction::gain_life(1), Instruction::draw(1)],
            ..ISLAND
        },
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Blue, ChoiceColor::Black],
                )),
                TargetPlan::exactly(5, TargetRule::graveyard(0, TargetRelation::Opponent)),
                &[
                    Instruction::EXILE,
                    Instruction::ReturnSourceToHand(TargetZone::Graveyard),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
