const DISCARD: Instruction = Instruction::Discard(PlayerSet::Each, AmountValue::Fixed(1));
const LOSE: Instruction = Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(1));
const DRAW: Instruction = Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1));
const SACRIFICE: Instruction = Instruction::EachPlayerSacrificesCreatures(1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalUpToStat {
            modes: &[
                SpellMode {
                    text: "Choose no modes.",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Each player discards a card.",
                    targets: TargetPlan::NONE,
                    program: &[DISCARD],
                },
                SpellMode {
                    text: "Each player loses 1 life and draws a card.",
                    targets: TargetPlan::NONE,
                    program: &[LOSE, DRAW],
                },
                SpellMode {
                    text: "Each player discards a card, loses 1 life and draws a card.",
                    targets: TargetPlan::NONE,
                    program: &[DISCARD, LOSE, DRAW],
                },
                SpellMode {
                    text: "Each player sacrifices a creature.",
                    targets: TargetPlan::NONE,
                    program: &[SACRIFICE],
                },
                SpellMode {
                    text: "Each player discards a card and sacrifices a creature.",
                    targets: TargetPlan::NONE,
                    program: &[DISCARD, SACRIFICE],
                },
                SpellMode {
                    text: "Each player loses 1 life, draws a card and sacrifices a creature.",
                    targets: TargetPlan::NONE,
                    program: &[LOSE, DRAW, SACRIFICE],
                },
                SpellMode {
                    text: "Each player discards a card, loses 1 life, draws a card and sacrifices a creature.",
                    targets: TargetPlan::NONE,
                    program: &[DISCARD, LOSE, DRAW, SACRIFICE],
                },
            ],
            counts: &[0, 1, 1, 2, 1, 2, 2, 3],
            maximum: StatValue::Fixed(3),
        }],
    }],
    ..CardRules::EMPTY
};
