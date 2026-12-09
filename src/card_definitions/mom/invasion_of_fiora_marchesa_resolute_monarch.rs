const LEGENDARY: Instruction = Instruction::DestroyCreaturesByLegendaryStatus(true);
const NONLEGENDARY: Instruction = Instruction::DestroyCreaturesByLegendaryStatus(false);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalUpToStat {
            modes: &[
                SpellMode {
                    text: "Destroy legendary creatures",
                    targets: TargetPlan::NONE,
                    program: &[LEGENDARY],
                },
                SpellMode {
                    text: "Destroy nonlegendary creatures",
                    targets: TargetPlan::NONE,
                    program: &[NONLEGENDARY],
                },
                SpellMode {
                    text: "Destroy both groups",
                    targets: TargetPlan::NONE,
                    program: &[LEGENDARY, NONLEGENDARY],
                },
            ],
            counts: &[1, 1, 2],
            maximum: StatValue::Fixed(2),
        }],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
