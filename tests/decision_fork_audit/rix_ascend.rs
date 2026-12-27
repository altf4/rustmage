use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Ascend],
        }],
        ..CardRules::EMPTY
    };
    const TOKENS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                token: Card::DrakeToken,
                amount: 6,
                tapped: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    let legend = "Ludevic, Necrogenius";
    let mut trial = Deal::new(&["Llanowar Elves", legend, legend, "Opt"])
        .rules("Llanowar Elves", &SOURCE)
        .rules("Opt", &TOKENS)
        .start(audit);
    trial.resolve("Llanowar Elves");
    trial.resolve(legend);
    // Resolve the first Ludevic's entry trigger before the next sorcery cast.
    trial.pass();
    trial.resolve("Opt");
    assert!(!trial.game().observe(P0).players[P0.index()].citys_blessing);
    trial.resolve(legend);
    assert_eq!(trial.kind(), K::Legend);
    for viewer in [P0, P1] {
        assert!(trial.game().observe(viewer).players[P0.index()].citys_blessing);
    }
    trial.first(K::Legend);
    assert!(trial.game().observe(P1).players[P0.index()].citys_blessing);
}
