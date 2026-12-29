//! The two Burst spells have no catalogue entry. Use same-cost instant
//! fixtures with their respective names bound into the printed count effects.
use crate::flows::{apply_raw_and_index, resolve};
use crate::keywords::{pass_pair, pay_activation};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn flame_burst_counts_only_firecats_still_in_either_graveyard() {
    const FLAME_BURST: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Any),
            &[Instruction::Damage {
                amount: AmountValue::Sum(&[
                    AmountValue::Fixed(2),
                    AmountValue::Stat(StatValue::GraveyardCopiesForSpell("Flame Burst")),
                ]),
                mode: DamageMode::Normal,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Lightning Strike").unwrap(), &FLAME_BURST)]);
    let mut g = scenario(P);
    let name = "Pardic Firecat";
    let living = play(&mut g, name);
    resolve(&mut g);
    assert!(g.keywords(living).contains(Keywords::HASTE));
    let first = put(&mut g, P, name, Zone::Graveyard);
    let second = put(&mut g, Q, name, Zone::Graveyard);
    put(&mut g, Q, name, Zone::Exile);
    put(&mut g, P, "Diligent Farmhand", Zone::Graveyard);
    assert_eq!(g.object_view(first).name, name);
    let spell = put(&mut g, P, "Lightning Strike", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    let mut branch = g.clone();
    branch.move_object(second, Zone::Exile);
    resolve(&mut branch);
    assert_eq!(branch.state.players[1].life, 17);
    resolve(&mut g);
    assert_eq!(g.state.players[1].life, 16);
}

#[test]
fn farmhand_searches_then_counts_for_muscle_burst() {
    const MUSCLE_BURST: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::CREATURE),
            &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Sum(&[
                    AmountValue::Fixed(3),
                    AmountValue::Stat(StatValue::GraveyardCopiesForSpell("Muscle Burst")),
                ]),
                power: 1,
                toughness: 1,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Titanic Growth").unwrap(), &MUSCLE_BURST)]);
    let mut g = scenario(P);
    let name = "Diligent Farmhand";
    let source = play(&mut g, name);
    resolve(&mut g);
    let island = put(&mut g, P, "Island", Zone::Library);
    let nonbasic = put(&mut g, P, "Evolving Wilds", Zone::Library);
    pay_activation(&mut g, source, 0, [0, 0, 0, 0, 1, 1], None);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    pass_pair(&mut g);
    reject(&mut g, Action::ChooseSearch { card: nonbasic });
    apply_raw_and_index(&mut g, Action::ChooseSearch { card: island });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    resolve(&mut g);
    assert!(g.on_battlefield(island) && g.object_view(island).tapped);
    assert_eq!(g.object_view(nonbasic).zone, Zone::Library);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    put(&mut g, Q, name, Zone::Graveyard);
    put(&mut g, Q, "Pardic Firecat", Zone::Graveyard);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, P, "Titanic Growth", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(bear)));
    resolve(&mut g);
    assert_eq!(stats(&g, bear), (7, 7));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, bear), (2, 2));
}
