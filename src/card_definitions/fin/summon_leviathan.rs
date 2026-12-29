// Direct typed behavior from the paired Oracle and pinned XMage sources.
const SEA_CREATURES: &[&str] = &["Kraken", "Leviathan", "Merfolk", "Octopus", "Serpent"];
const ATTACKS_THIS_TURN: &[Instruction] =
    &[Instruction::ScheduleAttackTriggerThisTurn { ability: 3 }];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::ReturnCreaturesWithoutSubtypes(SEA_CREATURES)],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 2 }, ATTACKS_THIS_TURN),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 3 }, ATTACKS_THIS_TURN),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedCreatureAttacksSubtypeAny(SEA_CREATURES),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterUnlessPayCosts {
                subject: CounterSubject::Related,
                costs: &[ResolutionCost {
                    mana: ManaCost {
                        generic: 2,
                        ..ManaCost::ZERO
                    },
                    ..ResolutionCost::FREE
                }],
                exile: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
