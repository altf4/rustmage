const DRAW: Instruction = Instruction::draw(1);
const LAND: Instruction = Instruction::MayPutHandLand {
    tapped: true,
    skip: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: Some(2),
        },
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::TAP
        },
        &[
            DRAW,
            LAND,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                minimum: 8,
                skip: 2,
            },
            DRAW,
            LAND,
        ],
    )],
    ..CardRules::EMPTY
};
