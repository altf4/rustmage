use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn announce_grant(g: &mut Game, player: Player, card: CardId, harmonize: bool) -> Action {
    let kind = if harmonize {
        GraveyardCastKind::Harmonize
    } else {
        GraveyardCastKind::Flashback
    };
    g.grant_graveyard_permission(player, g.object_ref(card), kind);
    if harmonize {
        Action::AnnounceGrantedHarmonize {
            card,
            face: CastFace::Normal,
        }
    } else {
        Action::AnnounceGrantedFlashback {
            card,
            flash_surcharge: false,
        }
    }
}

fn finish(g: &mut Game, target: CardId, sacrifice: Option<ObjectRef>, helper: Option<ObjectRef>) {
    for _ in 0..8 {
        if g.state.announcing.is_none() {
            return;
        }
        choose(g, |action| match action {
            Action::ChooseTarget {
                target: Target::Card(card),
            } => *card == target,
            Action::ChooseHarmonizer { object } => *object == helper,
            Action::ChooseAdditionalCost { object } => Some(*object) == sacrifice,
            Action::ChooseCastCost { .. } | Action::PayCosts { .. } => true,
            _ => false,
        });
    }
    panic!("cast did not complete");
}

#[test]
fn printed_cost_flashback_and_harmonize_keep_eaten_alives_mana_or_sacrifice_choice() {
    for harmonize in [false, true] {
        let p = Player::P0;
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Eaten Alive", Zone::Graveyard);
        let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let action = announce_grant(&mut g, p, spell, harmonize);
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 4];
        reject(&mut g, action.clone());

        let mut mana = g.clone();
        mana.state.players[p.index()].mana = [0, 0, 2, 0, 0, 3];
        act(&mut mana, action.clone());
        reject(&mut mana, Action::ChooseSpellCost { cost: 0 });
        act(&mut mana, Action::ChooseSpellCost { cost: 1 });
        finish(&mut mana, enemy, None, None);
        assert_eq!(mana.state.players[p.index()].mana, [0; 6]);
        settle(&mut mana);
        assert_eq!(mana.object_view(enemy).zone, Zone::Exile);
        assert_eq!(mana.object_view(spell).zone, Zone::Exile);

        let creature = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let sacrifice = g.object_ref(creature);
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        act(&mut g, action);
        reject(&mut g, Action::ChooseSpellCost { cost: 1 });
        act(&mut g, Action::ChooseSpellCost { cost: 0 });
        finish(&mut g, enemy, Some(sacrifice), None);
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(g.object_view(enemy).zone, Zone::Exile);
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
    }
}

#[test]
fn harmonize_can_reduce_the_generic_part_of_the_chosen_additional_payment() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Eaten Alive", Zone::Graveyard);
    let helper = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let action = announce_grant(&mut g, p, spell, true);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 0];
    act(&mut g, action);
    act(&mut g, Action::ChooseSpellCost { cost: 1 });
    let reference = g.object_ref(helper);
    finish(&mut g, enemy, None, Some(reference));
    assert!(g.object_view(helper).tapped);
    assert_eq!(g.object_view(helper).zone, Zone::Battlefield);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
}

#[test]
fn one_creature_can_pay_a_casting_tax_through_harmonize_then_be_sacrificed() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Eaten Alive", Zone::Graveyard);
    let thalia = put(
        &mut g,
        p.other(),
        "Thalia, Guardian of Thraben",
        Zone::Battlefield,
    );
    let creature = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let helper = g.object_ref(creature);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    let action = announce_grant(&mut g, p, spell, true);
    act(&mut g, action);
    act(&mut g, Action::ChooseSpellCost { cost: 0 });
    reject(&mut g, Action::ChooseHarmonizer { object: None });
    finish(&mut g, thalia, Some(helper), Some(helper));
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(thalia).zone, Zone::Exile);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
}
