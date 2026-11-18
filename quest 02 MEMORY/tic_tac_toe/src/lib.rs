pub fn tic_tac_toe(table: [[char; 3]; 3]) -> String {
    if horizontal('O',table)||vertical('O',table)||diagonals('O',table){
        return "player O won".to_string();
    }
    if horizontal('X',table)||vertical('X',table)||diagonals('X',table){
        return "player X won".to_string();
    }
return "tie".to_string();
} 

pub fn diagonals(player: char, table: [[char; 3]; 3]) -> bool {
let diag1=table[0][0]==player&&table[1][1]==player&&table[2][2]==player;
let diag2=table[0][2]==player&&table[1][1]==player&&table[2][0]==player;
diag1||diag2
}

pub fn horizontal(player:char,table: [[char; 3]; 3]) -> bool {
    for elment in table{
        let mut o=0;
        let mut x=0;
        for ch in elment{
            if ch=='O'{
            o+=1
            }else if ch=='X'{
            x+=1;
            }
        }
        if (player=='X'&&x==3)||(player=='O'&&o==3){
            return true;
        }
    }
    false
}

pub fn vertical(player: char, table: [[char; 3]; 3]) -> bool {
    for col in 0..3{
        let mut count=0;
        for row in 0..3{
            if table[row][col]==player{
                count+=1;
            }
        }
        if count==3{
            return true;
        }
    }
    false
}