//! Resolve copies and private placement through the normal action and reconstruction paths.
use super::*;
use rustmage_core::cards::authored::one;

#[test]
fn targeted_spells_controller_owns_the_retarget_decision() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::spell(INSTANT_OR_SORCERY)),
            &[Instruction::TargetControllerCopiesSpell { group: 0 }],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Shock"])
        .other(&[STARTER, "Opt"])
        .rules("Opt", &COPY)
        .start(&mut audit);
    t.cast("Shock", Some(Target::Player(P1)));
    t.act(Action::Pass);
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.cast("Opt", Some(Target::Spell(t.id("Shock"))));
    t.pass();
    assert_eq!(t.game().actor(), Some(P0));
    t.act(Action::SetStackTarget {
        index: 0,
        target: Target::Player(P0),
    });
    t.act(Action::FinishStackTargets);
    assert_eq!(t.game().state.stack[1].controller, P0);
    t.pass();
    t.pass();
    assert_eq!(t.game().state.players[0].life, 18);
    assert_eq!(t.game().state.players[1].life, 18);
    audit.check(&[K::Retarget]);
}

#[test]
fn private_bottom_order_survives_a_fork_between_picks() {
    const SETUP: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 2)]);
    const ORDER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::up_to(4, TargetRule::in_your_graveyard(0)),
            &[
                Instruction::PutOwnGraveyardTargetsOnBottom,
                Instruction::draw(4),
            ],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Opt", "Shock"])
        .top(&["Bear Cub", "Grizzly Bears"])
        .rules("Opt", &SETUP)
        .rules("Shock", &ORDER)
        .start(&mut audit);
    t.resolve("Opt");
    t.announce("Shock");
    t.target_card("Bear Cub");
    t.target_card("Grizzly Bears");
    t.finish_payment();
    t.pass();
    let cub = t.id("Bear Cub");
    for name in ["Grizzly Bears", "Bear Cub"] {
        assert!(t.game().observe(P1).effect_choice.is_none());
        t.act(Action::ChooseEffectObject {
            object: t.game().object_ref(t.id(name)),
        });
    }
    assert_eq!(t.game().object_view(t.id("Grizzly Bears")).zone, Zone::Hand);
    assert_eq!(t.game().object_view(cub).zone, Zone::Library);
    audit.check(&[K::EffectChoice]);
}
