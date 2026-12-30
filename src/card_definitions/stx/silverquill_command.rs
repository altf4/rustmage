const CREATURE: TargetSpec = TargetSpec::one(TargetRule::CREATURE);
const GRAVEYARD: TargetSpec = TargetSpec::one(TargetRule::Object(ObjectTarget {
    kinds: CREATURE_KIND,
    max_mana: 2,
    ..ObjectTarget::YOUR_GRAVEYARD
}));
const PLAYER: TargetSpec = TargetSpec::one(TargetRule::PLAYER);
const OPPONENT: TargetSpec = TargetSpec::one(TargetRule::OPPONENT);
const GROW: Instruction = Instruction::grow(Subject::Targets, 3, 3);
const FLY: Instruction = Instruction::GrantKeywords {
    subject: Subject::Targets,
    keywords: Keywords::FLYING,
};
const DRAW: Instruction = Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1));
const LOSE: Instruction = Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1));
const SACRIFICE: Instruction =
    Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::CREATURE, 1);
const SECOND: Instruction = Instruction::SelectGroup(1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Grant flight and reanimate",
            targets: TargetPlan::Groups(&[CREATURE, GRAVEYARD]),
            program: &[
                GROW,
                FLY,
                SECOND,
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Grant flight and draw",
            targets: TargetPlan::Groups(&[CREATURE, PLAYER]),
            program: &[GROW, FLY, SECOND, DRAW, LOSE],
        },
        SpellMode {
            text: "Grant flight and demand a sacrifice",
            targets: TargetPlan::Groups(&[CREATURE, OPPONENT]),
            program: &[GROW, FLY, SECOND, SACRIFICE],
        },
        SpellMode {
            text: "Reanimate and draw",
            targets: TargetPlan::Groups(&[GRAVEYARD, PLAYER]),
            program: &[
                Instruction::return_targets(ReturnSpec::OWNER),
                SECOND,
                DRAW,
                LOSE,
            ],
        },
        SpellMode {
            text: "Reanimate and demand a sacrifice",
            targets: TargetPlan::Groups(&[GRAVEYARD, OPPONENT]),
            program: &[
                Instruction::return_targets(ReturnSpec::OWNER),
                SECOND,
                SACRIFICE,
            ],
        },
        SpellMode {
            text: "Draw and demand a sacrifice",
            targets: TargetPlan::Groups(&[PLAYER, OPPONENT]),
            program: &[DRAW, LOSE, SECOND, SACRIFICE],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
