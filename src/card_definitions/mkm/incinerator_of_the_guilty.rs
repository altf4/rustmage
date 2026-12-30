const COMBAT_KEYWORDS: Keywords = Keywords::FLYING.union(Keywords::TRAMPLE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: COMBAT_KEYWORDS,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[
                Instruction::may(2),
                Instruction::CollectEvidenceX,
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::damage_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::DamagedPlayer,
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                },
                AmountValue::ChosenX,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
